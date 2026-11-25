=== FUN_1400e0ac0 1400e0ac0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400e0ac0(longlong param_1,int param_2)

{
  int *piVar1;
  longlong *plVar2;
  undefined8 *puVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  longlong *plVar8;
  undefined8 uVar9;
  longlong lVar10;
  int iVar11;
  longlong *plVar12;
  undefined8 *puVar13;
  undefined1 auStack_478 [32];
  int local_458;
  undefined8 local_450;
  undefined1 local_448 [16];
  longlong local_438;
  float local_430;
  int local_42c;
  int local_428;
  undefined8 *local_420;
  undefined8 local_418;
  longlong *local_410;
  longlong *plStack_408;
  longlong *local_400;
  longlong local_3f8;
  longlong *plStack_3f0;
  undefined8 local_3e8;
  undefined8 uStack_3e0;
  undefined **local_3d8 [40];
  undefined **local_298 [3];
  undefined1 local_280 [24];
  undefined1 local_268;
  undefined8 local_260;
  undefined8 local_258;
  undefined8 uStack_250;
  undefined1 local_248;
  undefined8 local_240;
  longlong *local_238;
  float local_230;
  undefined **local_228 [29];
  undefined **local_140 [29];
  undefined4 local_58;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_478;
  puVar13 = *(undefined8 **)(*(longlong *)(param_1 + 0xf8) + 0xf0);
  puVar3 = *(undefined8 **)(*(longlong *)(param_1 + 0xf8) + 0xf8);
  if (puVar13 == puVar3) {
    if (param_2 == 0x8050) {
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar10 + 0x10) < 1) &&
         (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
      }
      *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
      FUN_1400cbaf0(*(undefined8 *)(param_1 + 0xe8),
                    *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
    }
    else if (param_2 == 0x80ff) {
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar10 + 0x10) < 1) &&
         (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
      }
      *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
      FUN_1400cce30(*(undefined8 *)(param_1 + 0xe8),
                    *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
    }
    else {
      if (param_2 != 0x811d) {
        return 1;
      }
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar10 + 0x10) < 1) &&
         (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
      }
      *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
      FUN_1400cdf50(*(undefined8 *)(param_1 + 0xe8),
                    *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
    }
    lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if (*(longlong *)(lVar10 + 0x30) - *(longlong *)(lVar10 + 0x28) >> 4 != 0) {
      FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
    }
    FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
    return 1;
  }
  local_410 = (longlong *)0x0;
  plStack_408 = (longlong *)0x0;
  local_400 = (longlong *)0x0;
  do {
    local_3f8 = 0;
    plStack_3f0 = (longlong *)0x0;
    local_458 = 0;
    local_3f8 = FUN_1402cebe8(*puVar13,0,&ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniNote::RTTI_Type_Descriptor);
    if (local_3f8 == 0) {
      local_3f8 = 0;
      plStack_3f0 = (longlong *)0x0;
    }
    else {
      if (puVar13[1] != 0) {
        LOCK();
        piVar1 = (int *)(puVar13[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plStack_3f0 = (longlong *)puVar13[1];
    }
    plVar8 = plStack_3f0;
    if (local_3f8 == 0) {
LAB_1400e0c24:
      plVar8 = plStack_3f0;
      if (plStack_3f0 != (longlong *)0x0) {
        LOCK();
        plVar12 = plStack_3f0 + 1;
        lVar10 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar10 == 1) {
          (**(code **)*plStack_3f0)(plStack_3f0);
          LOCK();
          piVar1 = (int *)((longlong)plVar8 + 0xc);
          iVar11 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar11 == 1) {
            lVar10 = *plVar8;
            goto LAB_1400e0c51;
          }
        }
      }
    }
    else {
      if ((*(longlong *)(local_3f8 + 0x78) == 0) ||
         (*(int *)(*(longlong *)(local_3f8 + 0x78) + 8) == 0)) {
        if (plStack_408 == local_400) {
          FUN_1400207a0(&local_410,plStack_408,&local_3f8);
        }
        else {
          *plStack_408 = 0;
          plStack_408[1] = 0;
          if (plStack_3f0 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_3f0 + 1) = (int)plStack_3f0[1] + 1;
            UNLOCK();
          }
          *plStack_408 = local_3f8;
          plStack_408[1] = (longlong)plStack_3f0;
          plStack_408 = plStack_408 + 2;
        }
        goto LAB_1400e0c24;
      }
      if (plStack_3f0 != (longlong *)0x0) {
        LOCK();
        plVar12 = plStack_3f0 + 1;
        lVar10 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar10 != 1) goto LAB_1400e0c54;
        (**(code **)*plStack_3f0)(plStack_3f0);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar11 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar11 != 1) goto LAB_1400e0c54;
        lVar10 = *plVar8;
LAB_1400e0c51:
        (**(code **)(lVar10 + 8))(plVar8);
      }
    }
LAB_1400e0c54:
    puVar13 = puVar13 + 2;
  } while (puVar13 != puVar3);
  switch(param_2) {
  case 0x804b:
    lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if ((*(int *)(lVar10 + 0x10) < 1) &&
       (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
      FUN_140020260();
      *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
    }
    plVar8 = plStack_408;
    *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
    lVar10 = *(longlong *)(param_1 + 0xe8);
    plVar12 = local_410;
    if (local_410 != plStack_408) {
      do {
        FUN_1400ca3c0(lVar10,plVar12);
        plVar12 = plVar12 + 2;
      } while (plVar12 != plVar8);
      if (local_410 != plStack_408) {
        FUN_140048f50(*(undefined8 *)(lVar10 + 0x180),&local_410);
      }
    }
    break;
  case 0x804c:
    lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if ((*(int *)(lVar10 + 0x10) < 1) &&
       (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
      FUN_140020260();
      *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
    }
    *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
    FUN_140010320(param_1 + 0x108,&local_3e8,*(longlong *)(param_1 + 0xf8) + 0xf0);
    FUN_1400ca880(*(undefined8 *)(param_1 + 0xe8),&local_410,local_3e8._4_4_,uStack_3e0._4_4_);
    break;
  case 0x804d:
  case 0x804e:
    lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if ((*(int *)(lVar10 + 0x10) < 1) &&
       (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
      FUN_140020260();
      *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
    }
    *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
    FUN_1400cb2b0(*(undefined8 *)(param_1 + 0xe8),&local_410,param_2 == 0x804e);
    break;
  default:
    goto switchD_1400e0c8c_caseD_804f;
  case 0x8050:
    lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if ((*(int *)(lVar10 + 0x10) < 1) &&
       (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
      FUN_140020260();
      *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
    }
    *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
    FUN_1400cbaf0(*(undefined8 *)(param_1 + 0xe8),
                  *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
    break;
  case 0x8052:
    FUN_1402d2e00(local_3d8,0,0x388);
    plVar8 = (longlong *)FUN_14010423c();
    if (plVar8 == (longlong *)0x0) {
      uVar9 = 0;
    }
    else {
      uVar9 = (**(code **)(*plVar8 + 0xe8))(plVar8);
    }
    FUN_140102524(local_3d8,0x149,uVar9);
    local_268 = 1;
    local_260 = 0;
    local_258 = 0;
    uStack_250 = 0;
    local_248 = 1;
    local_240 = 0;
    local_238 = (longlong *)0x0;
    local_3d8[0] = CDialogTransScale::vftable;
    local_230 = 120.0;
    CWnd::CWnd((CWnd *)local_228);
    local_228[0] = CDarkEdit::vftable;
    CWnd::CWnd((CWnd *)local_140);
    local_140[0] = CDarkSpinButtonCtrl::vftable;
    local_58 = 0;
    local_230 = 1.0;
    lVar10 = FUN_1400ff748(local_3d8);
    if (lVar10 == 1) {
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar10 + 0x10) < 1) &&
         (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
      }
      *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
      FUN_140010320(param_1 + 0x108,&local_3e8,*(longlong *)(param_1 + 0xf8) + 0xf0);
      lVar10 = *(longlong *)(param_1 + 0xe8);
      local_430 = local_230;
      local_42c = local_3e8._4_4_;
      local_428 = -0x1000000;
      local_420 = (undefined8 *)0x0;
      local_418 = 0;
      local_438 = lVar10;
      local_420 = (undefined8 *)FUN_1400f3188(0x30);
      plVar8 = plStack_408;
      *local_420 = local_420;
      local_420[1] = local_420;
      local_420[2] = local_420;
      *(undefined2 *)(local_420 + 3) = 0x101;
      plVar12 = local_410;
      if (local_410 != plStack_408) {
        do {
          local_3f8 = 0;
          plStack_3f0 = (longlong *)0x0;
          FUN_1400ad070(local_438 + 0x218,&local_3f8,*(undefined4 *)(*plVar12 + 0x20));
          lVar6 = local_3f8;
          FUN_1400eff70(local_3f8,plVar12);
          iVar11 = local_428;
          if (local_428 == -0x1000000) {
            iVar11 = local_42c;
          }
          *(int *)(*plVar12 + 0x4c) =
               (int)((float)(*(int *)(*plVar12 + 0x4c) - local_42c) * local_430 + (float)iVar11);
          FUN_1400f00e0(lVar6,plVar12);
          plVar7 = plStack_3f0;
          lVar4 = *(longlong *)(local_438 + 400);
          if (plStack_3f0 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_3f0 + 1) = (int)plStack_3f0[1] + 1;
            UNLOCK();
          }
          local_3e8 = local_3f8;
          uStack_3e0 = plStack_3f0;
          if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
            *(undefined1 *)(lVar6 + 8) = 1;
            plVar5 = *(longlong **)(lVar4 + 0x30);
            if (plVar5 == *(longlong **)(lVar4 + 0x38)) {
              FUN_140020c00(lVar4 + 0x28,plVar5,&local_3e8);
            }
            else {
              *plVar5 = 0;
              plVar5[1] = 0;
              if (plStack_3f0 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_3f0 + 1) = (int)plStack_3f0[1] + 1;
                UNLOCK();
              }
              *plVar5 = lVar6;
              plVar5[1] = (longlong)plStack_3f0;
              *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
            }
          }
          plVar5 = uStack_3e0;
          if (uStack_3e0 != (longlong *)0x0) {
            LOCK();
            plVar2 = uStack_3e0 + 1;
            lVar6 = *plVar2;
            *(int *)plVar2 = (int)*plVar2 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*uStack_3e0)(uStack_3e0);
              LOCK();
              piVar1 = (int *)((longlong)plVar5 + 0xc);
              iVar11 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar11 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5);
              }
            }
          }
          local_3e8 = 0;
          uStack_3e0 = (longlong *)0x0;
          FUN_140047d60(*plVar12,&local_3e8);
          if (local_3e8 != 0) {
            FUN_1400ad270(&local_420,local_448,&local_3e8);
          }
          plVar5 = uStack_3e0;
          if (uStack_3e0 != (longlong *)0x0) {
            LOCK();
            plVar2 = uStack_3e0 + 1;
            lVar6 = *plVar2;
            *(int *)plVar2 = (int)*plVar2 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*uStack_3e0)(uStack_3e0);
              LOCK();
              piVar1 = (int *)((longlong)plVar5 + 0xc);
              iVar11 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar11 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5);
              }
            }
          }
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            plVar5 = plVar7 + 1;
            lVar6 = *plVar5;
            *(int *)plVar5 = (int)*plVar5 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plVar7)(plVar7);
              LOCK();
              piVar1 = (int *)((longlong)plVar7 + 0xc);
              iVar11 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar11 == 1) {
                (**(code **)(*plVar7 + 8))(plVar7);
              }
            }
          }
          local_450 = 0;
          local_458 = local_428;
          FUN_1400ce940(local_438,*plVar12 + 0x58,local_430,local_42c);
          plVar12 = plVar12 + 2;
        } while (plVar12 != plVar8);
      }
      FUN_1400ad3a0(lVar10,*local_420,local_420);
      FUN_140048f50(*(undefined8 *)(lVar10 + 0x180),&local_410);
      FUN_1400acc80(&local_420);
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if (*(longlong *)(lVar10 + 0x30) - *(longlong *)(lVar10 + 0x28) >> 4 != 0) {
        FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
      }
      FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
    }
    local_3d8[0] = CDialogTransScale::vftable;
    local_140[0] = CDarkSpinButtonCtrl::vftable;
    FUN_140102d4c(local_140);
    local_228[0] = CDarkEdit::vftable;
    FUN_140128dac(local_228);
    plVar8 = local_238;
    if (local_238 != (longlong *)0x0) {
      LOCK();
      plVar12 = local_238 + 1;
      lVar10 = *plVar12;
      *(int *)plVar12 = (int)*plVar12 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        (**(code **)*local_238)(local_238);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar11 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar11 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
    FUN_1400053a0(&local_260);
    FUN_1401019cc(local_280);
    local_298[0] = CBrush::vftable;
    FUN_140006010(local_298);
    FUN_1400fefd0(local_3d8);
    goto switchD_1400e0c8c_caseD_804f;
  case 0x80ad:
    lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if ((*(int *)(lVar10 + 0x10) < 1) &&
       (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
      FUN_140020260();
      *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
    }
    *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
    FUN_1400cc4f0(*(undefined8 *)(param_1 + 0xe8),&local_410);
    break;
  case 0x80b4:
    lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if ((*(int *)(lVar10 + 0x10) < 1) &&
       (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
      FUN_140020260();
      *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
    }
    *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
    FUN_1400cd680(*(undefined8 *)(param_1 + 0xe8),&local_410);
    break;
  case 0x811d:
    lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if ((*(int *)(lVar10 + 0x10) < 1) &&
       (*(longlong *)(lVar10 + 0x28) != *(longlong *)(lVar10 + 0x30))) {
      FUN_140020260();
      *(undefined8 *)(lVar10 + 0x30) = *(undefined8 *)(lVar10 + 0x28);
    }
    *(int *)(lVar10 + 0x10) = *(int *)(lVar10 + 0x10) + 1;
    FUN_1400cdf50(*(undefined8 *)(param_1 + 0xe8),
                  *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
  }
  lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
  if (*(longlong *)(lVar10 + 0x30) - *(longlong *)(lVar10 + 0x28) >> 4 != 0) {
    FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
  }
  FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
switchD_1400e0c8c_caseD_804f:
  FUN_1400201d0(&local_410);
  return 1;
}


=== FUN_1400df6c0 1400df6c0

undefined8 FUN_1400df6c0(longlong param_1,int param_2)

{
  longlong lVar1;
  
  if ((*(longlong *)(*(longlong *)(param_1 + 0xf8) + 0xf0) !=
       *(longlong *)(*(longlong *)(param_1 + 0xf8) + 0xf8)) && (param_2 == 0xe120)) {
    lVar1 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if (*(int *)(lVar1 + 0x10) < 1) {
      if (*(longlong *)(lVar1 + 0x28) != *(longlong *)(lVar1 + 0x30)) {
        FUN_140020260();
        *(undefined8 *)(lVar1 + 0x30) = *(undefined8 *)(lVar1 + 0x28);
      }
    }
    *(int *)(lVar1 + 0x10) = *(int *)(lVar1 + 0x10) + 1;
    FUN_1400c5f30(*(undefined8 *)(param_1 + 0xe8),*(longlong *)(param_1 + 0xf8) + 0xf0);
    lVar1 = *(longlong *)(param_1 + 0xf8);
    if (*(longlong *)(lVar1 + 0xf0) != *(longlong *)(lVar1 + 0xf8)) {
      FUN_140020260();
      *(undefined8 *)(lVar1 + 0xf8) = *(undefined8 *)(lVar1 + 0xf0);
    }
    lVar1 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if (*(longlong *)(lVar1 + 0x30) - *(longlong *)(lVar1 + 0x28) >> 4 != 0) {
      FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
    }
    FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
  }
  return 1;
}


=== FUN_1400df1c0 1400df1c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400df1c0(longlong param_1,int param_2)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  undefined8 *puVar4;
  undefined1 auStack_48 [32];
  undefined4 local_28;
  undefined4 uStack_24;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  if (*(longlong *)(*(longlong *)(param_1 + 0xf8) + 0xf0) !=
      *(longlong *)(*(longlong *)(param_1 + 0xf8) + 0xf8)) {
    FUN_140010320(param_1 + 0x108,&local_28);
    cVar3 = FUN_1400ced10();
    if (cVar3 == '\0') {
      puVar4 = (undefined8 *)FUN_1400c0ae0();
      FUN_140100198(*puVar4,0x10,0);
      LOCK();
      piVar1 = (int *)(CONCAT44(uStack_24,local_28) + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(CONCAT44(uStack_24,local_28) + -0x18) + 8))();
      }
    }
    if (param_2 == 0xe123) {
      FUN_1400df6c0(param_1,0xe120);
    }
  }
  return 1;
}


=== FUN_1400df2c0 1400df2c0

undefined8 FUN_1400df2c0(longlong param_1,int param_2)

{
  longlong lVar1;
  
  lVar1 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
  if (*(int *)(lVar1 + 0x10) < 1) {
    if (*(longlong *)(lVar1 + 0x28) != *(longlong *)(lVar1 + 0x30)) {
      FUN_140020260();
      *(undefined8 *)(lVar1 + 0x30) = *(undefined8 *)(lVar1 + 0x28);
    }
  }
  *(int *)(lVar1 + 0x10) = *(int *)(lVar1 + 0x10) + 1;
  FUN_1400cf7a0(*(undefined8 *)(param_1 + 0xe8),
                *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28),param_2 == 0x803a);
  lVar1 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
  if (*(longlong *)(lVar1 + 0x30) - *(longlong *)(lVar1 + 0x28) >> 4 != 0) {
    FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
  }
  FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
  return 1;
}


=== FUN_1400df380 1400df380

undefined8 FUN_1400df380(longlong param_1,int param_2)

{
  int *piVar1;
  longlong lVar2;
  longlong *plVar3;
  longlong lVar4;
  char cVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong lVar10;
  longlong *plVar11;
  
  if (param_2 == 0xe12a) {
    lVar10 = *(longlong *)(param_1 + 0xf8);
    if (*(longlong *)(lVar10 + 0xf0) != *(longlong *)(lVar10 + 0xf8)) {
      FUN_140020260();
      *(undefined8 *)(lVar10 + 0xf8) = *(undefined8 *)(lVar10 + 0xf0);
      lVar10 = *(longlong *)(param_1 + 0xf8);
    }
    lVar7 = 0;
    lVar2 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
    plVar6 = *(longlong **)(lVar2 + 0x330);
    plVar11 = *(longlong **)(lVar2 + 0x328);
    if (plVar11 != plVar6) {
      do {
        cVar5 = FUN_14000e560(plVar11,&DAT_1404067a8);
        if (cVar5 != '\0') {
          lVar10 = *(longlong *)(param_1 + 0xf8);
          plVar3 = *(longlong **)(lVar10 + 0xf8);
          if (plVar3 == *(longlong **)(lVar10 + 0x100)) {
            FUN_1400209b0(lVar10 + 0xf0,plVar3,plVar11);
          }
          else {
            *plVar3 = 0;
            plVar3[1] = 0;
            if (plVar11[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar11[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            *plVar3 = *plVar11;
            plVar3[1] = plVar11[1];
            *(longlong *)(lVar10 + 0xf8) = *(longlong *)(lVar10 + 0xf8) + 0x10;
          }
          plVar3 = *(longlong **)(*plVar11 + 0x60);
          for (plVar9 = *(longlong **)(*plVar11 + 0x58); plVar9 != plVar3; plVar9 = plVar9 + 2) {
            FUN_1400df670(plVar9,param_1);
            plVar8 = (longlong *)(*plVar9 + 0x58);
            if (*plVar8 != *(longlong *)(*plVar9 + 0x60)) {
              FUN_14004af90(plVar8,FUN_1400df670,param_1);
            }
          }
        }
        plVar11 = plVar11 + 2;
      } while (plVar11 != plVar6);
      lVar10 = *(longlong *)(param_1 + 0xf8);
    }
    if (DAT_1404067b5 != '\0') {
      lVar2 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      lVar4 = *(longlong *)(lVar2 + 0x358);
      FUN_1400adff0(lVar10 + 0xf0,*(undefined8 *)(lVar10 + 0xf8),lVar4,
                    *(longlong *)(lVar2 + 0x360) - lVar4 >> 4);
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      lVar2 = *(longlong *)(lVar10 + 0x340);
      FUN_1400adff0(*(longlong *)(param_1 + 0xf8) + 0xf0,
                    *(undefined8 *)(*(longlong *)(param_1 + 0xf8) + 0xf8),lVar2,
                    *(longlong *)(lVar10 + 0x348) - lVar2 >> 4);
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      lVar2 = *(longlong *)(lVar10 + 0x388);
      FUN_1400adff0(*(longlong *)(param_1 + 0xf8) + 0xf0,
                    *(undefined8 *)(*(longlong *)(param_1 + 0xf8) + 0xf8),lVar2,
                    *(longlong *)(lVar10 + 0x390) - lVar2 >> 4);
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      lVar2 = *(longlong *)(lVar10 + 0x370);
      FUN_1400adff0(*(longlong *)(param_1 + 0xf8) + 0xf0,
                    *(undefined8 *)(*(longlong *)(param_1 + 0xf8) + 0xf8),lVar2,
                    *(longlong *)(lVar10 + 0x378) - lVar2 >> 4);
    }
    *(undefined1 *)(*(longlong *)(param_1 + 0xf8) + 0x11c) = 0;
    FUN_1400f576c(param_1);
    plVar6 = (longlong *)FUN_14010423c();
    if (plVar6 == (longlong *)0x0) goto LAB_1400df64e;
  }
  else {
    if (param_2 != 0x803b) {
      return 1;
    }
    lVar7 = *(longlong *)(param_1 + 0xf8);
    if (*(longlong *)(lVar7 + 0xf0) != *(longlong *)(lVar7 + 0xf8)) {
      FUN_140020260();
      *(undefined8 *)(lVar7 + 0xf8) = *(undefined8 *)(lVar7 + 0xf0);
    }
    FUN_1400f576c(param_1);
    plVar6 = (longlong *)FUN_14010423c();
    if (plVar6 == (longlong *)0x0) {
      lVar7 = 0;
      goto LAB_1400df64e;
    }
  }
  lVar7 = (**(code **)(*plVar6 + 0xe8))(plVar6);
LAB_1400df64e:
  (**(code **)(*(longlong *)(lVar7 + 0x7d20) + 0x748))();
  return 1;
}


=== FUN_1400e0940 1400e0940

undefined8 FUN_1400e0940(longlong param_1,int param_2)

{
  longlong *plVar1;
  char cVar2;
  longlong *plVar3;
  longlong *plVar4;
  longlong lVar5;
  
  lVar5 = *(longlong *)(param_1 + 0xf8);
  if (*(longlong *)(lVar5 + 0xf0) != *(longlong *)(lVar5 + 0xf8)) {
    FUN_140020260();
    *(undefined8 *)(lVar5 + 0xf8) = *(undefined8 *)(lVar5 + 0xf0);
  }
  if (param_2 == 0xe12b) {
    lVar5 = *(longlong *)(param_1 + 0xe8);
    cVar2 = FUN_1400f0560(*(undefined8 *)(lVar5 + 400));
    if (cVar2 == '\0') {
      return 1;
    }
    plVar1 = *(longlong **)(*(longlong *)(lVar5 + 0x180) + 0x330);
    for (plVar4 = *(longlong **)(*(longlong *)(lVar5 + 0x180) + 0x328); plVar4 != plVar1;
        plVar4 = plVar4 + 2) {
      FUN_1400d0050(plVar4,0);
      plVar3 = (longlong *)(*plVar4 + 0x58);
      if (*plVar3 != *(longlong *)(*plVar4 + 0x60)) {
        FUN_14004af90(plVar3,FUN_1400d0050,0);
      }
    }
  }
  else {
    if (param_2 != 0xe12c) {
      return 1;
    }
    lVar5 = *(longlong *)(param_1 + 0xe8);
    cVar2 = FUN_1400f0600(*(undefined8 *)(lVar5 + 400));
    if (cVar2 == '\0') {
      return 1;
    }
    plVar1 = *(longlong **)(*(longlong *)(lVar5 + 0x180) + 0x330);
    for (plVar4 = *(longlong **)(*(longlong *)(lVar5 + 0x180) + 0x328); plVar4 != plVar1;
        plVar4 = plVar4 + 2) {
      FUN_1400d0050(plVar4,0);
      plVar3 = (longlong *)(*plVar4 + 0x58);
      if (*plVar3 != *(longlong *)(*plVar4 + 0x60)) {
        FUN_14004af90(plVar3,FUN_1400d0050,0);
      }
    }
  }
  FUN_140048f50(*(longlong *)(lVar5 + 0x180),*(longlong *)(lVar5 + 0x180) + 0x328);
  FUN_14004a460(*(undefined8 *)(lVar5 + 0x180));
  FUN_1401643b8(lVar5,0,0x7002,0);
  return 1;
}


=== FUN_1400df7c0 1400df7c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400df7c0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong lVar6;
  longlong *plVar7;
  char cVar8;
  undefined8 *puVar9;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  lVar4 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
  if ((*(int *)(lVar4 + 0x10) < 1) && (*(longlong *)(lVar4 + 0x28) != *(longlong *)(lVar4 + 0x30)))
  {
    FUN_140020260();
    *(undefined8 *)(lVar4 + 0x30) = *(undefined8 *)(lVar4 + 0x28);
  }
  *(int *)(lVar4 + 0x10) = *(int *)(lVar4 + 0x10) + 1;
  puVar5 = *(undefined8 **)(*(longlong *)(param_1 + 0xf8) + 0xf8);
  for (puVar9 = *(undefined8 **)(*(longlong *)(param_1 + 0xf8) + 0xf0); puVar9 != puVar5;
      puVar9 = puVar9 + 2) {
    local_48 = 0;
    local_38 = FUN_1402cebe8(*puVar9,0,&ChuniChartObject::RTTI_Type_Descriptor,
                             &ChuniNote::RTTI_Type_Descriptor);
    if (local_38 == 0) {
      local_38 = 0;
      plStack_30 = (longlong *)0x0;
    }
    else {
      if (puVar9[1] != 0) {
        LOCK();
        piVar1 = (int *)(puVar9[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plStack_30 = (longlong *)puVar9[1];
    }
    if (local_38 != 0) {
      FUN_1400c7be0(*(undefined8 *)(param_1 + 0xe8),&local_38,
                    **(undefined4 **)(*(longlong *)(param_1 + 0xf8) + 0x130));
    }
    plVar7 = plStack_30;
    if (plStack_30 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_30 + 1;
      lVar4 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plStack_30)(plStack_30);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
  }
  lVar4 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
  if (*(longlong *)(lVar4 + 0x30) - *(longlong *)(lVar4 + 0x28) >> 4 != 0) {
    FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
  }
  lVar4 = *(longlong *)(param_1 + 0xe8);
  if (*(longlong *)(*(longlong *)(lVar4 + 400) + 0x30) -
      *(longlong *)(*(longlong *)(lVar4 + 400) + 0x28) >> 4 != 0) {
    FUN_1401643b8(lVar4,0,0x7002,0);
  }
  cVar8 = FUN_1400f02d0(*(undefined8 *)(lVar4 + 400));
  if (cVar8 != '\0') {
    lVar6 = *(longlong *)(lVar4 + 0x218);
    FUN_14006ed30(lVar4 + 0x218,lVar4 + 0x218,*(undefined8 *)(lVar6 + 8));
    *(longlong *)(lVar6 + 8) = lVar6;
    *(longlong *)lVar6 = lVar6;
    *(longlong *)(lVar6 + 0x10) = lVar6;
    *(undefined8 *)(lVar4 + 0x220) = 0;
    FUN_1400c30f0(lVar4 + 0x228);
    FUN_14004a460(*(undefined8 *)(lVar4 + 0x180));
  }
  return 1;
}


