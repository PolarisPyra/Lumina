=== FUN_1400202e0 1400202e0

void FUN_1400202e0(ulonglong *param_1,undefined8 *param_2,undefined8 *param_3,ulonglong param_4)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  longlong lVar3;
  ulonglong uVar4;
  undefined8 *puVar5;
  ulonglong uVar6;
  ulonglong uVar7;
  ulonglong uVar8;
  ulonglong uVar9;
  ulonglong uVar10;
  longlong lVar11;
  
  if (param_4 != 0) {
    puVar1 = (undefined8 *)*param_1;
    puVar2 = (undefined8 *)param_1[1];
    if (param_4 <= (ulonglong)((longlong)(param_1[2] - (longlong)puVar2) >> 3)) {
      uVar9 = (longlong)puVar2 - (longlong)param_2 >> 3;
      if (param_4 < uVar9) {
        FUN_1402d2760(puVar2,puVar2 + -param_4,param_4 * 8);
        param_1[1] = (ulonglong)(puVar2 + ((longlong)(param_4 * 8) >> 3));
        FUN_1402d2760(-(param_4 * -8 - (longlong)param_2),param_2);
        do {
          param_3 = param_3 + -1;
          *param_2 = *param_3;
          param_2 = param_2 + 1;
          param_4 = param_4 - 1;
        } while (param_4 != 0);
        return;
      }
      FUN_1402d2760(param_2 + param_4);
      param_1[1] = (ulonglong)(param_2 + param_4 + uVar9);
      do {
        param_3 = param_3 + -1;
        *param_2 = *param_3;
        param_2 = param_2 + 1;
        param_4 = param_4 - 1;
      } while (param_4 != 0);
      return;
    }
    lVar11 = (longlong)puVar2 - (longlong)puVar1;
    if (0x1fffffffffffffffU - (lVar11 >> 3) < param_4) {
                    /* WARNING: Subroutine does not return */
      FUN_1400092c0();
    }
    uVar9 = param_4 + (lVar11 >> 3);
    uVar4 = (longlong)(param_1[2] - (longlong)puVar1) >> 3;
    if (0x1fffffffffffffff - (uVar4 >> 1) < uVar4) {
LAB_14002055b:
                    /* WARNING: Subroutine does not return */
      FUN_140002740();
    }
    uVar4 = (uVar4 >> 1) + uVar4;
    uVar8 = uVar9;
    if (uVar9 <= uVar4) {
      uVar8 = uVar4;
    }
    if (0x1fffffffffffffff < uVar8) goto LAB_14002055b;
    uVar8 = uVar8 * 8;
    if (uVar8 == 0) {
      uVar4 = 0;
    }
    else if (uVar8 < 0x1000) {
      uVar4 = FUN_1400f3188(uVar8);
    }
    else {
      if (uVar8 + 0x27 <= uVar8) goto LAB_14002055b;
      lVar3 = FUN_1400f3188();
      if (lVar3 == 0) goto LAB_140020567;
      uVar4 = lVar3 + 0x27U & 0xffffffffffffffe0;
      *(longlong *)(uVar4 - 8) = lVar3;
    }
    lVar3 = (longlong)param_2 - (longlong)puVar1 >> 3;
    puVar5 = (undefined8 *)(uVar4 + lVar3 * 8);
    uVar10 = param_4;
    do {
      param_3 = param_3 + -1;
      *puVar5 = *param_3;
      puVar5 = puVar5 + 1;
      uVar10 = uVar10 - 1;
    } while (uVar10 != 0);
    if ((param_4 == 1) && (param_2 == puVar2)) {
      uVar10 = uVar4;
      param_2 = puVar1;
    }
    else {
      FUN_1402d2760(uVar4,puVar1);
      lVar11 = (longlong)puVar2 - (longlong)param_2;
      uVar10 = uVar4 + (lVar3 + param_4) * 8;
    }
    FUN_1402d2760(uVar10,param_2,lVar11);
    uVar10 = *param_1;
    if (uVar10 != 0) {
      uVar7 = param_1[2] - uVar10 & 0xfffffffffffffff8;
      uVar6 = uVar10;
      if (0xfff < uVar7) {
        uVar7 = uVar7 + 0x27;
        uVar6 = *(ulonglong *)(uVar10 - 8);
        if (0x1f < (uVar10 - uVar6) - 8) {
LAB_140020567:
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34();
        }
      }
      FUN_140004c40(uVar6,uVar7);
    }
    *param_1 = uVar4;
    param_1[1] = uVar4 + uVar9 * 8;
    param_1[2] = uVar4 + uVar8;
  }
  return;
}


=== FUN_140106710 140106710

void FUN_140106710(longlong param_1,undefined8 *param_2,undefined8 *param_3,longlong param_4,
                  undefined4 param_5,undefined8 param_6)

{
  int iVar1;
  
  if (*(longlong *)(param_1 + 8) != 0) {
    iVar1 = FUN_1401070fc(param_1,param_4);
    if (iVar1 != 0) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)
                (*(undefined8 *)(param_1 + 8),*param_2,*param_3,*(undefined8 *)(param_4 + 0x18),
                 param_5,param_6);
    }
  }
  return;
}


=== FUN_140105020 140105020

undefined4 * FUN_140105020(undefined4 *param_1,undefined4 param_2,undefined4 param_3)

{
  *param_1 = param_2;
  param_1[1] = param_3;
  return param_1;
}


=== FUN_14010686c 14010686c

void FUN_14010686c(longlong param_1,undefined8 *param_2,longlong param_3,longlong param_4,
                  undefined4 param_5)

{
  int iVar1;
  
  if (*(longlong *)(param_1 + 8) != 0) {
    iVar1 = FUN_1401070fc(param_1,param_3);
    if (iVar1 != 0) {
      iVar1 = FUN_1401070fc(param_1,param_4);
      if (iVar1 != 0) {
        (*(code *)PTR__guard_dispatch_icall_1402e8838)
                  (*(undefined8 *)(param_1 + 8),*param_2,*(undefined8 *)(param_3 + 0x18),
                   *(undefined8 *)(param_4 + 0x18),param_5);
      }
    }
  }
  return;
}


=== FUN_140105b60 140105b60

void FUN_140105b60(longlong param_1)

{
  if (*(longlong *)(param_1 + 8) != 0) {
    (*(code *)PTR__guard_dispatch_icall_1402e8838)();
  }
  return;
}


=== FUN_14010530c 14010530c

CD2DResource *
FUN_14010530c(CD2DResource *param_1,CRenderTarget *param_2,longlong *param_3,longlong param_4,
             undefined4 *param_5,int param_6)

{
  longlong lVar1;
  longlong lVar2;
  
  CD2DResource::CD2DResource(param_1,param_2,param_6);
  *(undefined ***)param_1 = CD2DTextLayout::vftable;
  *(undefined8 *)(param_1 + 0x18) = 0;
  lVar1 = FUN_1401a6c14(&DAT_140402498,CProcessLocal<_AFX_D2D_STATE>::CreateObject);
  if (lVar1 == 0) {
LAB_140105417:
                    /* WARNING: Subroutine does not return */
    FUN_140101110();
  }
  FUN_140106aec(lVar1,0,0);
  if ((*(longlong *)(lVar1 + 0x20) != 0) && (lVar1 = *param_3, lVar1 != 0)) {
    lVar2 = FUN_1401a6c14(&DAT_140402498,CProcessLocal<_AFX_D2D_STATE>::CreateObject);
    if (lVar2 == 0) goto LAB_140105417;
    FUN_140106aec(lVar2,0,0);
    (*(code *)PTR__guard_dispatch_icall_1402e8838)
              (*(undefined8 *)(lVar2 + 0x20),lVar1,*(undefined4 *)(*param_3 + -0x10),
               *(undefined8 *)(param_4 + 0x18),*param_5,param_5[1],param_1 + 0x18);
  }
  return param_1;
}


=== FUN_140106aec 140106aec

undefined8 FUN_140106aec(longlong param_1,undefined4 param_2,undefined4 param_3)

{
  HRESULT HVar1;
  int iVar2;
  HMODULE pHVar3;
  FARPROC pFVar4;
  undefined8 uVar5;
  
  if (*(int *)(param_1 + 0x38) == 0) {
    if (*(int *)(param_1 + 0x3c) == 0) {
      HVar1 = CoInitialize((LPVOID)0x0);
      if (-1 < HVar1) {
        *(undefined4 *)(param_1 + 0x3c) = 1;
        goto LAB_140106b2d;
      }
    }
    else {
LAB_140106b2d:
      pHVar3 = (HMODULE)FUN_1400f4bdc(L"D2D1.dll");
      *(HMODULE *)(param_1 + 8) = pHVar3;
      if (pHVar3 != (HMODULE)0x0) {
        pFVar4 = GetProcAddress(pHVar3,"D2D1CreateFactory");
        if (pFVar4 != (FARPROC)0x0) {
          iVar2 = (*(code *)PTR__guard_dispatch_icall_1402e8838)
                            (param_2,&DAT_1402f1068,0,param_1 + 0x18);
          if (iVar2 < 0) {
            *(undefined8 *)(param_1 + 0x18) = 0;
            goto LAB_140106b42;
          }
        }
        pFVar4 = GetProcAddress(*(HMODULE *)(param_1 + 8),"D2D1MakeRotateMatrix");
        *(FARPROC *)(param_1 + 0x30) = pFVar4;
        pHVar3 = (HMODULE)FUN_1400f4bdc(L"DWrite.dll");
        *(HMODULE *)(param_1 + 0x10) = pHVar3;
        if (pHVar3 != (HMODULE)0x0) {
          pFVar4 = GetProcAddress(pHVar3,"DWriteCreateFactory");
          if (pFVar4 != (FARPROC)0x0) {
            (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_3,&DAT_1402f1078,param_1 + 0x20);
          }
        }
        CoCreateInstance((IID *)&DAT_1402f0bb8,(LPUNKNOWN)0x0,1,(IID *)&DAT_14033d220,
                         (LPVOID *)(param_1 + 0x28));
        *(undefined4 *)(param_1 + 0x38) = 1;
        goto LAB_140106bfc;
      }
    }
LAB_140106b42:
    uVar5 = 0;
  }
  else {
LAB_140106bfc:
    uVar5 = 1;
  }
  return uVar5;
}


