=== FUN_14004cee0 14004cee0

undefined8 * FUN_14004cee0(undefined8 *param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  undefined8 *puVar9;
  undefined8 *puVar10;
  
  *param_1 = 0;
  param_1[1] = 0;
  puVar5 = (undefined8 *)FUN_1400f3188(0x98);
  puVar9 = param_1 + 1;
  if (puVar5 == (undefined8 *)0x0) {
    puVar7 = (undefined8 *)0x10;
    *puVar9 = 0;
    *param_1 = 0x10;
    puVar10 = (undefined8 *)0x10;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    *puVar5 = std::
              _Ref_count_obj2<`public:_static_class_std::shared_ptr<ChuniNote>___cdecl_ChuniChartObject::create<ChuniNote>(void)'::`2'::DummyClass>
              ::vftable;
    *(undefined4 *)(puVar5 + 1) = 1;
    *(undefined4 *)((longlong)puVar5 + 0xc) = 1;
    puVar5[2] = `public:_static_class_std::shared_ptr<ChuniNote>___cdecl_ChuniChartObject::create<ChuniNote>(void)'
                ::__l2::DummyClass::vftable;
    puVar7 = puVar5 + 2;
    *(undefined4 *)(puVar5 + 3) = 0;
    puVar5[4] = 0;
    puVar5[5] = 0;
    puVar5[6] = 0;
    puVar5[7] = 0;
    puVar5[8] = 0;
    *(undefined4 *)(puVar5 + 9) = 0;
    *(undefined4 *)((longlong)puVar5 + 0x4c) = 1;
    puVar5[10] = 0x50;
    puVar5[0xb] = 0;
    *(undefined4 *)(puVar5 + 0xc) = 0;
    puVar5[0xd] = 0;
    puVar5[0xe] = 0;
    puVar5[0xf] = 0;
    puVar5[0x10] = 0;
    puVar5[0x11] = 0;
    puVar5[0x12] = 0;
    *param_1 = puVar7;
    *puVar9 = puVar5;
    if (puVar7 == (undefined8 *)0x0) {
      plVar8 = (longlong *)0x0;
      puVar10 = (undefined8 *)0x0;
      goto LAB_14004cfd3;
    }
    puVar10 = puVar7;
    if (puVar5 != (undefined8 *)0x0) {
      LOCK();
      *(int *)(puVar5 + 1) = *(int *)(puVar5 + 1) + 1;
      UNLOCK();
      puVar7 = (undefined8 *)*param_1;
    }
  }
  plVar8 = (longlong *)*puVar9;
LAB_14004cfd3:
  plVar6 = (longlong *)0x0;
  puVar9 = (undefined8 *)0x0;
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar8 + 0xc) = *(int *)((longlong)plVar8 + 0xc) + 1;
    UNLOCK();
    plVar6 = plVar8;
    puVar9 = puVar10;
  }
  plVar3 = (longlong *)puVar7[3];
  puVar7[2] = puVar9;
  puVar7[3] = plVar6;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar3 + 8))(plVar3);
    }
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar8 + 1;
    lVar4 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  return param_1;
}


=== FUN_140047610 140047610

undefined8 FUN_140047610(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  int iVar5;
  longlong lVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined8 uVar10;
  bool bVar11;
  undefined1 local_38;
  
  uVar10 = 0;
  plVar8 = (longlong *)0x0;
  lVar6 = *(longlong *)(param_1 + 0x18);
  if (lVar6 != 0) {
    iVar5 = *(int *)(lVar6 + 8);
    do {
      if (iVar5 == 0) goto LAB_14004765d;
      LOCK();
      iVar2 = *(int *)(lVar6 + 8);
      bVar11 = iVar5 == iVar2;
      if (bVar11) {
        *(int *)(lVar6 + 8) = iVar5 + 1;
      }
      else {
        iVar5 = iVar2;
      }
      UNLOCK();
    } while (!bVar11);
    uVar10 = *(undefined8 *)(param_1 + 0x10);
    plVar8 = *(longlong **)(param_1 + 0x18);
  }
LAB_14004765d:
  lVar6 = FUN_1402cebe8(uVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  plVar9 = plVar8;
  plVar3 = (longlong *)0x0;
  if (lVar6 == 0) {
    plVar9 = (longlong *)0x0;
    plVar3 = plVar8;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar3 + 1;
    lVar4 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar3)(plVar3);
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
  lVar4 = *param_2;
  lVar7 = 0;
  plVar8 = (longlong *)0x0;
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar9 + 0xc) = *(int *)((longlong)plVar9 + 0xc) + 1;
    UNLOCK();
    lVar7 = lVar6;
    plVar8 = plVar9;
  }
  *(longlong *)(lVar4 + 0x70) = lVar7;
  plVar3 = *(longlong **)(lVar4 + 0x78);
  *(longlong **)(lVar4 + 0x78) = plVar8;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 == 1) {
      (**(code **)(*plVar3 + 8))();
    }
  }
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar9 + 1;
    lVar6 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar9)(plVar9);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar5 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
  plVar8 = *(longlong **)(param_1 + 0x60);
  if (plVar8 == *(longlong **)(param_1 + 0x68)) {
    FUN_1400207a0(param_1 + 0x58,plVar8,param_2);
  }
  else {
    *plVar8 = 0;
    plVar8[1] = 0;
    if (param_2[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_2[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    *plVar8 = *param_2;
    plVar8[1] = param_2[1];
    *(longlong *)(param_1 + 0x60) = *(longlong *)(param_1 + 0x60) + 0x10;
  }
  FUN_14004d120(*(longlong *)(param_1 + 0x58),*(longlong *)(param_1 + 0x60),
                *(longlong *)(param_1 + 0x60) - *(longlong *)(param_1 + 0x58) >> 4,local_38);
  return 1;
}


