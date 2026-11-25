=== FUN_140043220 140043220

undefined1 FUN_140043220(void)

{
  return 1;
}


=== FUN_1400ab0b0 1400ab0b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ab0b0(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  float fVar4;
  int iVar5;
  longlong lVar6;
  undefined1 auStack_138 [32];
  undefined8 local_118;
  undefined4 local_110;
  undefined1 local_108;
  longlong local_f8;
  longlong *plStack_f0;
  undefined8 local_e8;
  longlong *plStack_e0;
  longlong *local_d8;
  undefined8 uStack_d0;
  longlong *local_c8;
  longlong *plStack_c0;
  undefined8 local_b8;
  longlong *plStack_b0;
  longlong *local_a8;
  undefined8 uStack_a0;
  longlong *local_98;
  longlong *plStack_90;
  undefined1 local_88 [80];
  longlong local_38;
  longlong *local_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_138;
  fVar4 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  local_108 = 0;
  local_110 = 0;
  local_118 = &DAT_1404067a8;
  FUN_14000db10(*(longlong *)(param_1 + 0x68) + 0x108,local_88,(int)((float)(int)param_3 * fVar4),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar4));
  lVar6 = *(longlong *)(param_1 + 0x58);
  if (local_38 != lVar6) goto LAB_1400ab488;
  local_e8 = 0;
  plStack_e0 = (longlong *)0x0;
  local_d8 = (longlong *)0x0;
  uStack_d0 = 0;
  local_c8 = (longlong *)0x0;
  plStack_c0 = (longlong *)0x0;
  local_b8 = 0;
  plStack_b0 = (longlong *)0x0;
  local_a8 = (longlong *)0x0;
  uStack_a0 = 0;
  local_98 = (longlong *)0x0;
  plStack_90 = (longlong *)0x0;
  iVar5 = *(int *)(param_1 + 0x50);
  if (iVar5 == 0xc) {
    local_f8 = 0;
    plStack_f0 = (longlong *)0x0;
    local_118 = (undefined *)((ulonglong)local_118._4_4_ << 0x20);
    local_f8 = FUN_1402cebe8(lVar6,0,&ChuniChartObject::RTTI_Type_Descriptor,
                             &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
    if (local_f8 == 0) {
      local_f8 = 0;
      plStack_f0 = (longlong *)0x0;
    }
    else {
      if (*(longlong *)(param_1 + 0x60) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plStack_f0 = *(longlong **)(param_1 + 0x60);
    }
    if (local_c8 == plStack_c0) {
      FUN_1400207a0(&uStack_d0,local_c8,&local_f8);
    }
    else {
      *local_c8 = 0;
      local_c8[1] = 0;
      if (plStack_f0 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
        UNLOCK();
      }
      *local_c8 = local_f8;
      local_c8[1] = (longlong)plStack_f0;
      local_c8 = local_c8 + 2;
    }
LAB_1400ab41d:
    plVar3 = plStack_f0;
    if (plStack_f0 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_f0 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_f0)(plStack_f0);
        LOCK();
        piVar1 = (int *)((longlong)plVar3 + 0xc);
        iVar5 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plVar3 + 8))(plVar3);
        }
      }
    }
  }
  else {
    if (iVar5 == 10) {
      local_f8 = 0;
      plStack_f0 = (longlong *)0x0;
      local_118 = (undefined *)((ulonglong)local_118._4_4_ << 0x20);
      local_f8 = FUN_1402cebe8(lVar6,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniChartEventTimeline::RTTI_Type_Descriptor);
      if (local_f8 == 0) {
        local_f8 = 0;
        plStack_f0 = (longlong *)0x0;
      }
      else {
        if (*(longlong *)(param_1 + 0x60) != 0) {
          LOCK();
          piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plStack_f0 = *(longlong **)(param_1 + 0x60);
      }
      if (plStack_e0 == local_d8) {
        FUN_1400207a0(&local_e8,plStack_e0,&local_f8);
      }
      else {
        *plStack_e0 = 0;
        plStack_e0[1] = 0;
        if (plStack_f0 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
          UNLOCK();
        }
        *plStack_e0 = local_f8;
        plStack_e0[1] = (longlong)plStack_f0;
        plStack_e0 = plStack_e0 + 2;
      }
      goto LAB_1400ab41d;
    }
    if (iVar5 == 0xb) {
      local_f8 = 0;
      plStack_f0 = (longlong *)0x0;
      local_118 = (undefined *)((ulonglong)local_118._4_4_ << 0x20);
      local_f8 = FUN_1402cebe8(lVar6,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
      if (local_f8 == 0) {
        local_f8 = 0;
        plStack_f0 = (longlong *)0x0;
      }
      else {
        if (*(longlong *)(param_1 + 0x60) != 0) {
          LOCK();
          piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plStack_f0 = *(longlong **)(param_1 + 0x60);
      }
      if (local_98 == plStack_90) {
        FUN_1400207a0(&uStack_a0,local_98,&local_f8);
      }
      else {
        *local_98 = 0;
        local_98[1] = 0;
        if (plStack_f0 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
          UNLOCK();
        }
        *local_98 = local_f8;
        local_98[1] = (longlong)plStack_f0;
        local_98 = local_98 + 2;
      }
      goto LAB_1400ab41d;
    }
    if (iVar5 == 0xd) {
      local_f8 = 0;
      plStack_f0 = (longlong *)0x0;
      local_118 = (undefined *)((ulonglong)local_118._4_4_ << 0x20);
      local_f8 = FUN_1402cebe8(lVar6,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniChartEventBeatChange::RTTI_Type_Descriptor);
      if (local_f8 == 0) {
        local_f8 = 0;
        plStack_f0 = (longlong *)0x0;
      }
      else {
        if (*(longlong *)(param_1 + 0x60) != 0) {
          LOCK();
          piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plStack_f0 = *(longlong **)(param_1 + 0x60);
      }
      if (plStack_b0 == local_a8) {
        FUN_1400207a0(&local_b8,plStack_b0,&local_f8);
      }
      else {
        *plStack_b0 = 0;
        plStack_b0[1] = 0;
        if (plStack_f0 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
          UNLOCK();
        }
        *plStack_b0 = local_f8;
        plStack_b0[1] = (longlong)plStack_f0;
        plStack_b0 = plStack_b0 + 2;
      }
      goto LAB_1400ab41d;
    }
  }
  FUN_1400c9730(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),&local_e8);
  FUN_1400201d0(&uStack_a0);
  FUN_1400201d0(&local_b8);
  FUN_1400201d0(&uStack_d0);
  FUN_1400201d0(&local_e8);
LAB_1400ab488:
  if (local_30 != (longlong *)0x0) {
    LOCK();
    plVar3 = local_30 + 1;
    lVar6 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*local_30)(local_30);
      LOCK();
      piVar1 = (int *)((longlong)local_30 + 0xc);
      iVar5 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        (**(code **)(*local_30 + 8))(local_30);
      }
    }
  }
  return;
}


=== FUN_1400ab7d0 1400ab7d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ab7d0(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong lVar8;
  longlong *plVar9;
  longlong *plVar10;
  undefined1 auStack_d8 [32];
  undefined *local_b8;
  undefined4 local_b0;
  undefined1 local_a8;
  longlong local_98;
  longlong *plStack_90;
  undefined1 local_88 [72];
  int local_40;
  longlong local_38;
  longlong *local_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  local_a8 = 0;
  local_b0 = 0;
  local_b8 = &DAT_1404067a8;
  FUN_14000db10(*(longlong *)(param_1 + 0x68) + 0x108,local_88,(int)((float)(int)param_3 * fVar3),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar3));
  if ((local_40 != *(int *)(param_1 + 0x50)) || (local_38 != *(longlong *)(param_1 + 0x58)))
  goto LAB_1400ab9f6;
  local_b8 = (undefined *)((ulonglong)local_b8 & 0xffffffff00000000);
  local_98 = FUN_1402cebe8(*(longlong *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor,
                           &ChuniChartEventReferenceImage::RTTI_Type_Descriptor);
  if (local_98 == 0) {
    local_98 = 0;
    plStack_90 = (longlong *)0x0;
  }
  else {
    if (*(longlong *)(param_1 + 0x60) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plStack_90 = *(longlong **)(param_1 + 0x60);
  }
  lVar5 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180);
  plVar6 = *(longlong **)(lVar5 + 0x3c0);
  if (*(longlong **)(lVar5 + 0x3b8) != plVar6) {
    plVar9 = *(longlong **)(lVar5 + 0x3b8);
    do {
      plVar10 = plVar9 + 2;
      if (*(int *)(local_98 + 8) == *(int *)(*plVar9 + 8)) goto joined_r0x0001400ab92f;
      plVar9 = plVar10;
    } while (plVar10 != plVar6);
  }
  goto LAB_1400ab9c8;
joined_r0x0001400ab92f:
  for (; plVar10 != plVar6; plVar10 = plVar10 + 2) {
    lVar7 = *plVar10;
    lVar8 = plVar10[1];
    *plVar10 = 0;
    plVar10[1] = 0;
    plVar10[-2] = lVar7;
    plVar9 = (longlong *)plVar10[-1];
    plVar10[-1] = lVar8;
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar9 + 1;
      lVar7 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar7 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar4 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
  }
  plVar6 = *(longlong **)(*(longlong *)(lVar5 + 0x3c0) + -8);
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar9 = plVar6 + 1;
    lVar7 = *plVar9;
    *(int *)plVar9 = (int)*plVar9 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  *(longlong *)(lVar5 + 0x3c0) = *(longlong *)(lVar5 + 0x3c0) + -0x10;
LAB_1400ab9c8:
  plVar6 = plStack_90;
  if (plStack_90 != (longlong *)0x0) {
    LOCK();
    plVar9 = plStack_90 + 1;
    lVar5 = *plVar9;
    *(int *)plVar9 = (int)*plVar9 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plStack_90)(plStack_90);
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
LAB_1400ab9f6:
  if (local_30 != (longlong *)0x0) {
    LOCK();
    plVar6 = local_30 + 1;
    lVar5 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*local_30)(local_30);
      LOCK();
      piVar1 = (int *)((longlong)local_30 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*local_30 + 8))(local_30);
      }
    }
  }
  return;
}


